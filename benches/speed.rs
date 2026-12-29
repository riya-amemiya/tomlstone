use std::fmt::Write;
use std::hint::black_box;
use std::time::Instant;

const ROUNDS: usize = 5;
const BYTES: usize = 2_000_000;

const SETTINGS: &str = r##"# Settings of an editor
theme = "dark"
language = "en"

[font]
family = "Example Mono"
fallback = ["Example Sans", "Example Emoji"]
size = 13.5
line-height = 1.2
ligatures = true

[window]
columns = 120
rows = 40
opacity = 0.95
padding = { x = 8, y = 4 }

[colors]
background = "#101418"
foreground = "#e6e6e6"
cursor = "#ffb000"
palette = [
    "#1c1f24", "#ff6c6b", "#98be65", "#da8548",
    "#51afef", "#c678dd", "#5699af", "#abb2bf",
]

[keys]
copy = "ctrl+shift+c"
paste = "ctrl+shift+v"
search = "ctrl+f"
"next tab" = 'ctrl+tab'
"##;

const MANIFEST: &str = r#"[package]
name = "example"
version = "1.4.2"
edition = "2024"
description = "A program that shows a manifest"
license = "MIT"
include = ["/src", "/README.md", "/LICENSE"]

[dependencies]
alpha = "1.0.3"
beta = { version = "2.7", default-features = false, features = ["std", "derive"] }
gamma = { path = "../gamma", version = "=0.3.1" }
delta.workspace = true

[target.'cfg(unix)'.dependencies]
epsilon = "0.29"

[profile.release]
lto = "fat"
codegen-units = 1

[[bin]]
name = "example"
path = "src/main.rs"

[[bench]]
name = "speed"
harness = false
"#;

fn repeated(count: usize, write: impl Fn(&mut String, usize)) -> String {
    (0..count).fold(String::new(), |mut text, i| {
        write(&mut text, i);
        text
    })
}

fn array(count: usize, write: impl Fn(&mut String, usize)) -> String {
    let items = repeated(count, |text, i| {
        write(text, i);
        text.push_str(",\n");
    });
    format!("items = [\n{items}]\n")
}

fn package(text: &mut String, i: usize) {
    let _ = write!(
        text,
        "[[package]]\nname = \"package-{i}\"\nversion = \"{}.{}.{}\"\nchecksum = \"{:064x}\"\ndependencies = [\n \"package-{}\",\n \"package-{}\",\n]\n\n",
        i % 3,
        i % 17,
        i % 29,
        (i as u128 + 1) * 0x9e37_79b9_7f4a_7c15_f39c_c060,
        i * 7 % 400,
        i * 13 % 400,
    );
}

fn documents() -> [(&'static str, String); 12] {
    [
        ("settings of 34 lines", SETTINGS.to_owned()),
        ("manifest of 29 lines", MANIFEST.to_owned()),
        ("lock file of 400 packages", repeated(400, package)),
        (
            "table of 1,000 keys",
            repeated(1_000, |text, i| {
                let _ = writeln!(text, "key-{i} = {i}");
            }),
        ),
        (
            "5,000 integers",
            array(5_000, |text, i| {
                let _ = write!(text, "{}", i * i * 97);
            }),
        ),
        (
            "5,000 floats",
            array(5_000, |text, i| {
                let _ = write!(text, "{}.{:03}", i * 31, i % 1_000);
            }),
        ),
        (
            "2,000 date-times",
            array(2_000, |text, i| {
                let _ = write!(
                    text,
                    "2026-{:02}-{:02}T{:02}:{:02}:00.5Z",
                    i % 12 + 1,
                    i % 28 + 1,
                    i % 24,
                    i % 60
                );
            }),
        ),
        (
            "2,000 basic strings",
            array(2_000, |text, i| {
                let _ = write!(text, "\"the quick brown fox jumps over {i} lazy dogs\"");
            }),
        ),
        (
            "2,000 strings with escapes",
            array(2_000, |text, i| {
                let _ = write!(text, r#""first line {i}\n\t\"second\" \u00e9 line\\""#);
            }),
        ),
        (
            "2,000 strings outside ASCII",
            array(2_000, |text, i| {
                let _ = write!(
                    text,
                    "\"\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{6587}\u{5b57}\u{5217} {i}\""
                );
            }),
        ),
        (
            "500 inline tables",
            array(500, |text, i| {
                let _ = write!(
                    text,
                    "{{ name = \"point {i}\", x = {i}, y = {i}.5, on = true }}"
                );
            }),
        ),
        (
            "multi-line string of 1,000 lines",
            format!(
                "text = \"\"\"\n{}\"\"\"\n",
                repeated(1_000, |text, i| {
                    let _ = writeln!(text, "line {i} of a long text");
                })
            ),
        ),
    ]
}

fn time(calls: usize, call: &mut dyn FnMut()) -> f64 {
    let start = Instant::now();
    for _ in 0..calls {
        call();
    }
    start.elapsed().as_secs_f64() * 1e6 / calls as f64
}

fn main() {
    println!("| Microseconds of one call | tomlstone | toml::Table | toml::de::DeTable |");
    println!("| --- | ---: | ---: | ---: |");

    for (name, text) in documents() {
        let text = text.as_str();
        assert_eq!(
            tomlstone::parse(text).unwrap().entries().len(),
            text.parse::<toml::Table>().unwrap().len()
        );
        let mut parsers: [&mut dyn FnMut(); 3] = [
            &mut || drop(black_box(tomlstone::parse(black_box(text)))),
            &mut || drop(black_box(black_box(text).parse::<toml::Table>())),
            &mut || drop(black_box(toml::de::DeTable::parse(black_box(text)))),
        ];
        let calls = BYTES.div_ceil(text.len());
        let mut best = [f64::MAX; 3];
        for _ in 0..ROUNDS {
            for (best, parser) in best.iter_mut().zip(&mut parsers) {
                *best = best.min(time(calls, parser));
            }
        }
        let [own, table, borrowed] = best;
        println!("| {name} | {own:.2} | {table:.2} | {borrowed:.2} |");
    }
}
