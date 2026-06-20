# fsplit-rs

Splitting delimited text looks trivial until a field contains the delimiter.
This crate is a small, dependency-free splitter that keeps quoted fields,
doubled quotes, and backslash escapes intact. The `fsplit` binary and the
library share one parser, so the CLI and the API never drift apart.

## What it does

- Reads records from a file or from stdin, one record per line
- Treats `"` as a quoting character and `""` as an escaped quote
- Honours `\\` escapes inside quoted fields
- Reports `UnclosedQuote` and `DanglingEscape` with the offending line number
- Re-quotes output with `--output quoted` so it can be fed back in
- Skips blank lines instead of emitting phantom rows

## Usage

```sh
cargo run --quiet -- samples/records.csv --delim ,
```

Quoted output, so commas inside fields stay visible:

```sh
cargo run --quiet -- samples/records.csv --delim , --output quoted
```

Stdin works too:

```sh
printf 'a,"b,c"\n' | cargo run --quiet --
```

## Caveats

- The delimiter must be a single character; pass a literal tab, not `\\t`
- A quote in the middle of an unquoted field stays as plain text
- Multi-line quoted records are not supported yet, one record per line
- There is no header handling, every row is treated the same

## Tests

```sh
cargo test
```

Unit tests sit next to the parser in `src/splitter.rs`; the integration
tests in `tests/splitter_test.rs` exercise the public API.
