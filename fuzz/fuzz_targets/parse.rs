#![no_main]

use std::ptr;

use libfuzzer_sys::fuzz_target;
use tomlstone::{Table, Value, parse};

const OVERFLOW: &str = "floating-point number overflowed";

fn check(own: &Table, other: &toml::Table, lines: usize) {
    assert_eq!(own.entries().len(), other.len());
    assert!(own.entries().is_sorted_by_key(|entry| entry.line));
    for entry in own.entries() {
        assert!((1..=lines).contains(&entry.line));
        assert!(
            own.get(&entry.key)
                .is_some_and(|value| ptr::eq(value, &entry.value))
        );
        compare(&entry.value, &other[&*entry.key], lines);
    }
}

fn compare(own: &Value, other: &toml::Value, lines: usize) {
    match (own, other) {
        (Value::String(own), toml::Value::String(other)) => assert_eq!(own, other),
        (Value::Integer(own), toml::Value::Integer(other)) => assert_eq!(own, other),
        (Value::Float(own), toml::Value::Float(other)) => {
            assert!(own.to_bits() == other.to_bits() || (own.is_nan() && other.is_nan()));
        }
        (Value::Boolean(own), toml::Value::Boolean(other)) => assert_eq!(own, other),
        (Value::Datetime(own), toml::Value::Datetime(other)) => {
            assert_eq!(own.parse::<toml::value::Datetime>().unwrap(), *other);
        }
        (Value::Array(own), toml::Value::Array(other)) => {
            assert_eq!(own.len(), other.len());
            for (own, other) in own.iter().zip(other) {
                compare(own, other, lines);
            }
        }
        (Value::Table(own), toml::Value::Table(other)) => check(own, other, lines),
        _ => panic!("{own:?} {other:?}"),
    }
}

fuzz_target!(|input: &str| {
    let lines = input.split('\n').count();
    match parse(input) {
        Ok(own) => match input.parse() {
            Ok(other) => check(&own, &other, lines),
            Err(error) => assert_eq!(error.message(), OVERFLOW),
        },
        Err(error) => assert!((1..=lines).contains(&error.line())),
    }
});
