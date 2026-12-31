mod parser;

pub use parser::parse;

use std::borrow::Cow;
use std::collections::HashMap;
use std::fmt;

const INDEXED: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    line: usize,
    message: String,
}

impl Error {
    #[must_use]
    pub fn line(&self) -> usize {
        self.line
    }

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

#[derive(Clone, Debug, PartialEq)]
pub enum Value<'a> {
    String(Cow<'a, str>),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Datetime(&'a str),
    Array(Vec<Value<'a>>),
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

#[derive(Clone, Debug)]
pub struct Entry<'a> {
    pub key: Cow<'a, str>,
    pub line: usize,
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
    #[must_use]
    pub fn entries(&self) -> &[Entry<'a>] {
        &self.entries
    }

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
