#!/bin/bash -eu

cd "$SRC/tomlstone"

cargo fuzz build -O --debug-assertions

cp fuzz/target/x86_64-unknown-linux-gnu/release/parse "$OUT/"
zip -j "$OUT/parse_seed_corpus.zip" fuzz/corpus/parse/*
