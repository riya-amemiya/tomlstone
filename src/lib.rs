//! A parser of [TOML 1.1.0](https://toml.io/en/v1.1.0).
//!
//! [`parse`] reads a document into a tree of tables that keeps the keys in the
//! order of the document and the line of each key, so a program can name the
//! line of a setting that it does not accept. A key or a string without an
//! escape borrows from the input. The crate does not write TOML.
//!
//! ```
//! use tomlstone::Value;
//!
//! let text = "title = \"example\"\n\n[window]\nwidth = 120\nopacity = \"high\"\n";
//! let document = tomlstone::parse(text)?;
//! assert_eq!(document.get("title"), Some(&Value::String("example".into())));
//!
//! let Some(Value::Table(window)) = document.get("window") else {
//!     panic!("the document has a window table");
//! };
//! for entry in window.entries() {
//!     match (&*entry.key, &entry.value) {
//!         ("width", Value::Integer(width)) => assert_eq!(*width, 120),
//!         (key, _) => assert_eq!((key, entry.line), ("opacity", 5)),
//!     }
//! }
//! # Ok::<(), tomlstone::Error>(())
//! ```

mod parser;

pub use parser::parse;

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;

const INDEXED: usize = 64;

/// The first error in a document, which [`parse`] returns.
///
/// It is displayed as the line and the message.
///
/// ```
/// let error = tomlstone::parse("a = 1\na = 2").unwrap_err();
/// assert_eq!(error.line(), 2);
/// assert_eq!(error.message(), "key `a` is defined twice");
/// assert_eq!(error.to_string(), "line 2: key `a` is defined twice");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    line: usize,
    message: String,
}

impl Error {
    /// The line of the error, counted from 1.
    ///
    /// For a key or a table that is defined twice, this is the line of the
    /// second definition.
    #[must_use]
    pub fn line(&self) -> usize {
        self.line
    }

    /// What is wrong, without the line.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "line {}: {}", self.line, self.message)
    }
}

impl std::error::Error for Error {}

/// The value of a key or an item of an array.
#[derive(Clone, Debug, PartialEq)]
pub enum Value<'a> {
    /// A string of any of the four kinds, with its escapes replaced. It borrows
    /// from the input when it has no escape.
    String(Cow<'a, str>),
    /// An integer in any of the four bases. [`parse`] refuses one outside the
    /// range of `i64`.
    Integer(i64),
    /// The `f64` nearest to a float of the document. It is infinite when the
    /// float is outside the range of `f64`.
    Float(f64),
    /// `true` or `false`.
    Boolean(bool),
    /// A date-time with or without an offset, a date, or a time, as the
    /// document writes it. [`parse`] checks its form and the range of each
    /// field. A time without seconds, such as `07:32`, means `07:32:00`.
    Datetime(&'a str),
    /// The items of an array, or the tables that headers such as `[[name]]`
    /// define.
    Array(Vec<Value<'a>>),
    /// A table that a header, a dotted key, or an inline table defines.
    Table(Table<'a>),
}

#[derive(Clone, Copy, Debug)]
enum Kind {
    Value,
    Implicit,
    Header,
    Dotted,
    Tables,
}

/// A key of a [`Table`] with its value.
///
/// Two entries are equal when their keys and their values are equal. Their
/// lines make no difference.
#[derive(Clone, Debug)]
pub struct Entry<'a> {
    /// The key without its quotes and with its escapes replaced. It borrows
    /// from the input when it has no escape.
    pub key: Cow<'a, str>,
    /// The line where the document first names the key, counted from 1.
    pub line: usize,
    /// The value of the key.
    pub value: Value<'a>,
    kind: Kind,
}

impl PartialEq for Entry<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.value == other.value
    }
}

#[derive(Clone)]
struct Index<'a>(HashMap<Cow<'a, str>, usize>);

/// The keys of a table with their values, in the order of the document.
///
/// Two tables are equal when they have the same keys with equal values. The
/// order of the keys, their lines, and the form in which the document writes a
/// table make no difference.
///
/// ```
/// use tomlstone::parse;
///
/// assert_eq!(parse("a.b = 1\na.c = 2")?, parse("[a]\nc = 2\nb = 1")?);
/// # Ok::<(), tomlstone::Error>(())
/// ```
#[derive(Clone, Default)]
pub struct Table<'a> {
    entries: Vec<Entry<'a>>,
    index: Option<Box<Index<'a>>>,
}

impl fmt::Debug for Table<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Table")
            .field("entries", &self.entries)
            .finish_non_exhaustive()
    }
}

impl PartialEq for Table<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.entries.len() == other.entries.len()
            && self
                .entries
                .iter()
                .all(|entry| other.get(&entry.key) == Some(&entry.value))
    }
}

impl<'a> Table<'a> {
    /// Every key with its value, in the order in which the document first names
    /// the keys.
    #[must_use]
    pub fn entries(&self) -> &[Entry<'a>] {
        &self.entries
    }

    /// The value of `key`, or `None` when the table has no such key.
    ///
    /// `key` is one key and not a path, so `get("a.b")` finds the quoted key
    /// `"a.b"` and never the key `b` of the table `a`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Value<'a>> {
        self.find(key).map(|index| &self.entries[index].value)
    }

    fn find(&self, key: &str) -> Option<usize> {
        match &self.index {
            Some(index) => index.0.get(key).copied(),
            None => self.entries.iter().position(|entry| entry.key == key),
        }
    }

    fn insert(&mut self, key: Cow<'a, str>, line: usize, value: Value<'a>, kind: Kind) -> usize {
        let at = self.entries.len();
        if let Some(index) = &mut self.index {
            index.0.insert(key.clone(), at);
        }
        self.entries.push(Entry {
            key,
            line,
            value,
            kind,
        });
        if at + 1 == INDEXED {
            let keys = self.entries.iter().map(|entry| entry.key.clone());
            self.index = Some(Box::new(Index(keys.zip(0..).collect())));
        }
        at
    }
}

fn failure<T>(line: usize, message: impl Into<String>) -> Result<T, Error> {
    Err(Error {
        line,
        message: message.into(),
    })
}
