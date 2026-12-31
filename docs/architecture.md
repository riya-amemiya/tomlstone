# TOML parser

`tomlstone` reads a document of TOML 1.1.0 into a tree of tables. Every key
keeps its place in the document and its line, so a caller can name the line of
a value that it does not accept. The crate has no dependency and no `unsafe`.

```mermaid
flowchart TD
    lib["lib: Error, Value, Entry, Table"] --> parser["parser: parse, keys, headers, pairs, arrays, inline tables, scalars"]
    parser --> tables["parser/tables: dotted, pass, open"]
    parser --> strings["parser/strings: the four kinds of string, escapes"]
    parser --> number["parser/number: integers, floats"]
    parser --> date["parser/date: dates and times"]
```

## The tree

A `Table` is a vector of `Entry` in the order in which the document first names
the keys. An `Entry` holds the key, the line of that first name, and the
`Value`. Tables that a header or a dotted key creates on its way are entries
like the ones that a pair writes.

A key or a string without an escape is a `Cow::Borrowed` slice of the input,
and one with an escape is a `Cow::Owned` string. A `Value::Datetime` is always a
slice of the input.

`Table::find` compares a key with the entries one by one while the table has
fewer than 64 entries, the constant `INDEXED`. From then on the table holds an
`Index`, a `HashMap` from each key to its position, so a document of many keys
takes time in proportion to its length. The index stands behind a `Box`, so a
small table pays for one pointer. `Table::get` reads through `find`, and the
`Debug` output shows the entries alone.

TOML gives the keys of a table no order, so two tables are equal when they have
the same number of entries and `Table::get` finds every key of one in the other
with an equal value. Two entries are equal when their keys and their values are.
Neither comparison reads the line or the `Kind` of an entry.

## Kinds of entries

TOML refuses a second definition of a table, but lets a header add to a table
that another header only passed through. Each `Entry` therefore holds a private
`Kind` that tells how it was made.

| `Kind`     | Made by                                         | A later header `[k]`   | A later header `[k.x]` | A later dotted key `k.x` |
| ---------- | ----------------------------------------------- | ---------------------- | ---------------------- | ------------------------ |
| `Value`    | A pair, also one with an inline table or an array | Refused                | Refused                | Refused                  |
| `Implicit` | The parts of a header before its last one       | Turns it into `Header` | Accepted               | Turns it into `Dotted`   |
| `Header`   | The last part of `[k]`                          | Refused                | Accepted               | Refused                  |
| `Dotted`   | The parts of a dotted key before its last one   | Refused                | Accepted               | Accepted                 |
| `Tables`   | The last part of `[[k]]`                        | Refused                | Goes to the last table | Refused                  |

`tables::pass` handles a part of a header before the last one, `tables::open`
the last part, and `tables::dotted` a part of a dotted key before the last one.
Each looks the key up, inserts it when it is missing, and returns the table
that it leads to. TOML 1.1.0 wants all pairs of a table that a dotted key
defines under one header, so `dotted` turns `Implicit` into `Dotted`, and after
`[a.b.c]`, `[a]`, and `b.x = 1` a header `[a.b]` is refused. `[[k]]` appends a
table to an entry of the kind `Tables` and refuses any other one.

## Parsing

`parse` is one pass over the bytes of the input. A `Parser` holds the input, the
position, and the line, and `newline` counts the lines, also those inside of
multi-line strings. Each turn of the loop in `parse` reads one header, one pair,
or an empty line, and `finish_line` then accepts blanks, a comment, and the end
of the line. The first error ends the parse, and `Error` holds its line and its
message. An error about a key that is already defined names the line where its
header or its pair starts.

`header` returns a reference to the table that it opens, and `pair` writes into
that table until the next header. `pair` checks that the key is new before it
reads the value.

`array` and `inline` read their items in the same way. `skip_filler` passes over
blanks, line breaks, and comments before and after each item, and the closing
bracket may follow a comma. A key, its `=`, and the start of its value stand on
one line, also in an inline table, so `pair` skips blanks alone.

`Parser::deeper` limits the nesting to 64 levels, the constant `MAX_DEPTH`. An
array, an inline table, and a dot of a key each take one level of the value
that they lead to, and the dots of a header are counted on their own. The
recursion of `value`, and that of the `Drop` of a tree, is therefore bounded, and
a crafted document does not overflow the stack.

## Scalars

A value that starts with none of `"`, `'`, `[`, and `{` is a word of letters,
digits, and the characters `+`, `-`, `_`, `.`, and `:`. When the word is a date
and a space and a digit follow it, the word goes on with the time after the
space. `scalar` then tells `true`, `false`, `inf`, and `nan` apart, and hands
any other word to `number` and to `is_datetime`.

`number` checks the form itself, because `str::parse` accepts forms that TOML
refuses, such as `1.`, `.5`, and `+0x1`. Underscores stand only between two
digits, and a decimal number has no leading zero. The digits without their
underscores then go to `i64::from_str_radix` or to `str::parse`, so an integer
outside the range of `i64` is refused. A float is the nearest `f64`, and one
outside the range of `f64`, such as `1e400`, is infinite.

`is_datetime` checks the four forms of a date-time with an offset, a date-time
without one, a date, and a time. The day must exist in its month, also in a leap
year, an hour is below 24, a minute below 60, and a second at most 60, so a leap
second is accepted. `after_seconds` accepts a time that ends after its minutes,
and `Value::Datetime` then holds the text without seconds. A fraction follows
seconds alone and may have any number of digits.

## Strings

`basic_line` and `literal_line` read a string that ends on its line, and also
read quoted keys. `multiline_basic` and `multiline_literal` drop a line break
right after the opening quotes and keep every other one as the document writes
it, so CRLF stays CRLF. `closing` leaves up to two quotes before the closing
quotes in the string.

The two readers of basic strings remember where the text since the last escape
starts and copy it only when an escape follows, so a string without one is
never copied. `escape` decodes the escapes of TOML 1.1.0, and `unicode` reads
the digits of `\xHH`, `\uHHHH`, and `\UHHHHHHHH` and refuses a number that is no
Unicode scalar value. `continuation` drops a backslash at the end of a line with
every blank and line break after it. A control character other than a tab is
refused in strings and in comments.

## Tests

`tests/parse.rs` checks each form, and for each refused form the line and the
message.

`tests/toml_test.rs` reads the documents that toml-test lists for TOML 1.1.0 in
`files-toml-1.1.0`, as packaged in `toml-test-data` 2.14.1. They are in
`tests/data/toml-test` with their license. The 218 valid documents have a JSON
file of tagged values, which a small JSON reader of the test reads, and the test
compares the whole tree with it. A date-time is compared after its letters are
in upper case, its space is a `T`, missing seconds are `:00`, and the trailing
zeros of its fraction are gone. The 494 invalid documents are refused, some of
them already by `fs::read_to_string` because they are not UTF-8.

The fuzz target `parse` compares each accepted document with the tree that the
`toml` crate reads. That crate also accepts documents that TOML 1.1.0 refuses,
such as one with a line break before the `=` of a pair in an inline table, so
the target does not compare refusals. The one text that it refuses and this
crate accepts is a float outside the range of `f64`, about which the
specification says nothing. The target also checks that the line of each entry
and of an error is a line of the input, and that `Table::get` finds every
entry.
